//! The clay piles of round 5. Their height gives an impression of the amount.
//! Only the number beside them says how much it is. A single chip beside a number is a sign and no
//! pile, as in round 8.

use bevy::prelude::*;
use poker_unfolded::{Chips, Event, Return, View};
use poker_words as say;

use crate::art::{self, Art};
use crate::paint::{Parent, at, shadow};
use crate::play::Table;

macro_rules! painting {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../art/rounds/05-overhaul/elements/",
            $name,
            ".png"
        ))
    };
}

const PILES: [&[u8]; 6] = [
    painting!("chips/1"),
    painting!("chips/2"),
    painting!("chips/3"),
    painting!("chips/4"),
    painting!("chips/5"),
    painting!("chips/6"),
];

/// The painting of a single chip.
const LONE: usize = 0;

fn size(amount: Chips) -> usize {
    match amount {
        ..=10 => 0,
        11..=20 => 1,
        21..=40 => 2,
        41..=80 => 3,
        81..=160 => 4,
        _ => 5,
    }
}

/// Only the first pile grows. The small one beside it is painting 2 on the selected table.
fn pot_piles(amount: Chips) -> Option<[usize; 2]> {
    (amount > 0).then(|| [size(amount), 1])
}

#[derive(Default)]
pub struct Piles([Option<Pile>; 6]);

struct Pile {
    image: Handle<Image>,
    height_per_width: f32,
}

impl Pile {
    fn stretched(&self) -> ImageNode {
        ImageNode {
            image_mode: NodeImageMode::Stretch,
            ..ImageNode::new(self.image.clone())
        }
    }
}

impl Piles {
    fn unpack(&mut self, images: &mut Assets<Image>, index: usize) {
        self.0[index].get_or_insert_with(|| {
            let (image, pixels) = art::picture_with_size(images, PILES[index], "clay chips");
            // In the perspective of the selected table a single chip is 104 × 51.
            let height_per_width = 0.78 * pixels.y as f32 / pixels.x as f32;
            Pile {
                image,
                height_per_width,
            }
        });
    }

    fn of(&self, index: usize) -> &Pile {
        self.0[index]
            .as_ref()
            .expect("pile unpacked before drawing")
    }

    #[cfg(any(test, feature = "undrawn"))]
    pub fn pictures(&self) -> impl Iterator<Item = &Handle<Image>> {
        self.0.iter().flatten().map(|pile| &pile.image)
    }

    fn draw(&self, parent: &mut Parent, (x, y): (f32, f32), width: f32, index: usize) {
        let pile = self.of(index);
        let height = width * pile.height_per_width;
        // The soft shadow lies under the foot. Keep its rounded corners off the painting.
        parent.spawn((
            Node {
                border_radius: BorderRadius::all(percent(50)),
                ..at(x, y - width * 0.45, width, width * 0.45)
            },
            BoxShadow(vec![shadow(4.0, 8.0, Color::BLACK.with_alpha(0.5))]),
            Pickable::IGNORE,
        ));
        parent.spawn((
            at(x, y - height, width, height),
            pile.stretched(),
            Pickable::IGNORE,
        ));
    }
}

/// Bring out the lone chip at the first deal, and each size of pile when first needed.
pub fn unpack(table: Res<Table>, mut art: ResMut<Art>, mut images: ResMut<Assets<Image>>) {
    if !table.is_changed() || table.hall().is_some() || table.is_arriving() {
        return;
    }
    art.piles.unpack(&mut images, LONE);
    let view = table.view();
    for amount in say::won(view).into_values().filter(|&n| n > 0) {
        art.piles.unpack(&mut images, size(amount));
    }
    if let Some(back) = going_back(view) {
        art.piles.unpack(&mut images, size(back.amount));
    }
    if let Some(piles) = pot_piles(view.pot.total()) {
        for index in piles {
            art.piles.unpack(&mut images, index);
        }
    }
}

/// Only while the return itself is on show. The chips are already in the member's stack.
pub fn going_back(view: &View) -> Option<Return> {
    match view.history.last()? {
        Event::Returned(back) => Some(*back),
        _ => None,
    }
}

/// A single chip beside a number, as a sign that it counts chips.
pub fn sign(parent: &mut Parent, art: &Art) {
    let node = Node {
        width: px(SIGN),
        // Seen from higher up than a pile, as the board of round 8 draws it.
        height: px(0.58 * SIGN),
        flex_shrink: 0.0,
        ..default()
    };
    parent.spawn((node, art.piles.of(LONE).stretched(), Pickable::IGNORE));
}

/// How wide that is.
pub const SIGN: f32 = 48.0;

pub fn pile(parent: &mut Parent, art: &Art, place: (f32, f32), amount: Chips) {
    art.piles.draw(parent, place, 104.0, size(amount));
}

pub fn pot(parent: &mut Parent, art: &Art, (x, y): (f32, f32), amount: Chips) {
    if let Some([main, small]) = pot_piles(amount) {
        art.piles.draw(parent, (x, y), 112.0, main);
        art.piles.draw(parent, (x + 112.0, y + 12.0), 112.0, small);
    }
}
