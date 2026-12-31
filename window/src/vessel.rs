//! The two things that chips fall into, as `art/rounds/08-pot-and-movement` paints them: the pot and the pan of
//! a side pot. Each has its painting, an inside of its own size, and a way in which the chips in it are seen.

use bevy::prelude::*;

use crate::art;
use crate::chip::{Opening, Seen};
use crate::fall::Inside;

pub struct Vessel {
    bytes: &'static [u8],
    name: &'static str,
    /// How large the painting is, and the part of it that has paint on it.
    painting: Vec2,
    painted: Rect,
    /// The opening on the painting, and how chips are seen there.
    opening: Opening,
    seen: Seen,
    pub inside: Inside,
    /// Where the amount stands on its front.
    pub number: Number,
}

/// Where the amount stands, in shares of the painted part.
pub struct Number {
    /// Its middle, and how wide it can be, of the width.
    pub middle: f32,
    pub widest: f32,
    /// The top of its line, of the height, and how high that is, of the width.
    pub top: f32,
    pub line: f32,
}

macro_rules! painting {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../art/rounds/08-pot-and-movement/elements/",
            $name,
            ".png"
        ))
    };
}
pub(crate) use painting;

const POT_OPENS: Vec2 = Vec2::new(552.0, 254.0);

pub static POT: Vessel = Vessel {
    bytes: painting!("pot"),
    name: "pot",
    painting: Vec2::new(1100.0, 642.0),
    painted: Rect {
        min: Vec2::ZERO,
        max: Vec2::new(1100.0, 642.0),
    },
    opening: Opening {
        middle: POT_OPENS,
        half: Vec2::new(411.0, 164.0),
    },
    seen: Seen {
        middle: POT_OPENS,
        // On the boards one length is 16.2 pixels in a pot that is 392 wide.
        scale: 16.2 * 1100.0 / 392.0,
        toward: 0.4,
        up: 0.917,
    },
    inside: Inside {
        rim: 9.03,
        floor: 7.7,
        depth: 3.85,
    },
    number: Number {
        middle: 0.5,
        widest: 0.62,
        top: 0.70,
        line: 0.18,
    },
};

const PAN_OPENS: Vec2 = Vec2::new(312.0, 202.0);

pub static PAN: Vessel = Vessel {
    bytes: painting!("side-pot"),
    name: "pan of a side pot",
    painting: Vec2::new(938.0, 532.0),
    painted: Rect {
        min: Vec2::new(35.0, 3.0),
        max: Vec2::new(936.0, 531.0),
    },
    opening: Opening {
        middle: PAN_OPENS,
        half: Vec2::new(255.0, 122.0),
    },
    // It is painted from a little higher up than the pot.
    seen: Seen {
        middle: PAN_OPENS,
        scale: 44.3,
        toward: 0.478,
        up: 0.878,
    },
    inside: Inside {
        rim: 5.76,
        floor: 5.2,
        depth: 4.2,
    },
    // Its handle takes the rest of the width.
    number: Number {
        middle: 0.31,
        widest: 0.52,
        top: 0.62,
        line: 0.2,
    },
};

impl PartialEq for Vessel {
    /// There is only one of each.
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

/// Where a pot or a pan stands on the still: the left edge and the foot of what is painted, and its width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub left: f32,
    pub foot: f32,
    pub width: f32,
}

impl Vessel {
    /// How many pixels of the still one of the painting is at this place.
    fn scale(&self, place: &Place) -> f32 {
        place.width / self.painted.width()
    }

    /// The part of the still that it covers there. Chips can lie higher.
    pub fn area(&self, place: &Place) -> Rect {
        let height = self.painted.height() * self.scale(place);
        let Place { left, foot, width } = *place;
        Rect::new(left, foot - height, left + width, foot)
    }

    /// The whole painting, from the corner of that part.
    pub fn picture(&self, place: &Place) -> Rect {
        let scale = self.scale(place);
        Rect::from_corners(Vec2::ZERO, self.painting * scale).translate(-self.painted.min * scale)
    }

    /// How the chips in it are seen there.
    pub fn seen(&self, place: &Place) -> Seen {
        let scale = self.scale(place);
        let from_the_corner = (self.seen.middle - self.painted.min) * scale;
        Seen {
            middle: self.area(place).min + from_the_corner,
            scale: self.seen.scale * scale,
            ..self.seen
        }
    }

    /// The opening of its painting, and how the chips in it are seen there.
    pub fn as_painted(&self) -> (&Opening, &Seen) {
        (&self.opening, &self.seen)
    }

    pub fn unpacked(&self, images: &mut Assets<Image>) -> Painted {
        let mut whole = art::read(self.bytes, self.name);
        art::clear_the_fringe(&mut whole);
        let halo = images.add(art::halo(&whole, GLOW));
        let mut front = whole.clone();
        self.cut_to_the_front(&mut front);
        let mut add = |mut picture: Image| {
            art::add_smaller_copies(&mut picture);
            images.add(picture)
        };
        Painted {
            whole: add(whole),
            front: add(front),
            halo,
        }
    }

    /// Where the light around it lies at this place, from the corner of the part that it covers.
    pub fn halo(&self, place: &Place) -> Rect {
        self.picture(place).inflate(art::HALO * self.scale(place))
    }

    /// Leaves only what lies in front of the opening.
    fn cut_to_the_front(&self, picture: &mut Image) {
        let width = picture.width() as usize;
        let Opening { middle, half } = self.opening;
        for (index, [.., alpha]) in art::pixels(picture).iter_mut().enumerate() {
            let at = Vec2::new((index % width) as f32, (index / width) as f32) + 0.5;
            let to = (at - middle) / half;
            // How many pixels it lies outside the lower half of the rim.
            let outside = (to.length() - 1.0) * half.y;
            let shows = if to.y < 0.0 {
                0.0
            } else {
                (outside + 0.5).clamp(0.0, 1.0)
            };
            *alpha = (shows * f32::from(*alpha)).round() as u8;
        }
    }
}

/// Its pictures, once they are unpacked.
#[derive(Clone)]
pub struct Painted {
    pub whole: Handle<Image>,
    /// What of it lies before the chips in it.
    pub front: Handle<Image>,
    /// The light around it once somebody has won it.
    pub halo: Handle<Image>,
}

/// The light around what somebody has won.
pub const GLOW: Color = Color::srgba_u8(0xff, 0xc9, 0x4d, 0xb3);
