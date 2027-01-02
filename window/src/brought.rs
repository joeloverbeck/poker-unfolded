//! The pictures that members brought along. Each is unpacked before the first time that it is worn. That takes longer
//! than a picture of the window may, and would hold up whatever moves just then, so those that somebody may wear next
//! are read beside the drawing.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use bevy::prelude::*;
use poker_unfolded::Seat;

use crate::art;

/// Whose seat it is, and where the picture lies in the program. Several can take one seat.
type Which = (Seat, usize);

/// A picture as it lies in the program, and whose seat it is for.
#[derive(Clone, Copy)]
pub struct Packed {
    pub seat: Seat,
    pub bytes: &'static [u8],
}

impl Packed {
    fn which(self) -> Which {
        (self.seat, self.bytes.as_ptr().addr())
    }

    fn read(self) -> Image {
        art::with_smaller_copies(self.bytes, &format!("of a face at {:?}", self.seat))
    }
}

#[derive(Default)]
pub struct Brought {
    /// Those that have been worn, with their size in pixels.
    unpacked: BTreeMap<Which, (Handle<Image>, UVec2)>,
    soon: Arc<Mutex<Soon>>,
}

/// Those that somebody may wear next. One thread reads them, one after the other, while there are any to read.
#[derive(Default)]
struct Soon {
    wanted: Vec<Packed>,
    here: BTreeMap<Which, Image>,
    /// Whether the thread is at it.
    is_reading: bool,
}

impl Brought {
    /// Reads this WebP or PNG picture, unless that has been done.
    pub fn unpack(&mut self, images: &mut Assets<Image>, packed: Packed) {
        let Brought { unpacked, soon } = self;
        unpacked.entry(packed.which()).or_insert_with(|| {
            let here = lock(soon).take(packed);
            let image = here.unwrap_or_else(|| packed.read());
            let size = image.size();
            (images.add(image), size)
        });
    }

    /// Begins to read those of these that nobody has worn yet. It lets go of any other, because a
    /// full set of a member's pictures takes more than 200 MB.
    pub fn read_ahead(&self, mut wanted: Vec<Packed>) {
        wanted.retain(|it| !self.unpacked.contains_key(&it.which()));
        let mut soon = lock(&self.soon);
        let all: BTreeSet<Which> = wanted.iter().map(|it| it.which()).collect();
        soon.here.retain(|it, _| all.contains(it));
        soon.wanted = wanted;
        if !soon.is_reading && soon.next().is_some() {
            soon.is_reading = true;
            // Once the window has closed, nobody wants any more.
            let soon = Arc::downgrade(&self.soon);
            thread::spawn(move || while soon.upgrade().is_some_and(|it| read_the_next(&it)) {});
        }
    }

    /// Whether nobody is expected to wear another one.
    pub fn has_none_ahead(&self) -> bool {
        lock(&self.soon).wanted.is_empty()
    }

    /// The same picture and its size in pixels, once it is unpacked.
    pub fn worn(&self, packed: Packed) -> Option<(Handle<Image>, UVec2)> {
        self.unpacked.get(&packed.which()).cloned()
    }

    /// Whether this picture is there for whoever wears it next, once all that can be read by now has been.
    #[cfg(test)]
    pub fn is_ready(&self, packed: Packed) -> bool {
        while lock(&self.soon).is_reading {
            thread::yield_now();
        }
        let here = lock(&self.soon).here.contains_key(&packed.which());
        here || self.unpacked.contains_key(&packed.which())
    }

    /// All the pictures of whoever takes this seat that are unpacked.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn of(&self, seat: Seat) -> Vec<Handle<Image>> {
        let theirs = self
            .unpacked
            .iter()
            .filter(|((whose, _), _)| *whose == seat);
        theirs.map(|(_, (picture, _))| picture.clone()).collect()
    }
}

impl Soon {
    /// This one, if it has been read. It is worn now, so nobody wants it any more.
    fn take(&mut self, packed: Packed) -> Option<Image> {
        self.wanted.retain(|it| it.which() != packed.which());
        self.here.remove(&packed.which())
    }

    fn next(&self) -> Option<Packed> {
        let mut wanted = self.wanted.iter().copied();
        wanted.find(|it| !self.here.contains_key(&it.which()))
    }
}

fn lock(soon: &Mutex<Soon>) -> MutexGuard<'_, Soon> {
    soon.lock().expect("nobody else failed")
}

/// Reads the next of these, unless there is none. Says whether there was one.
fn read_the_next(all: &Mutex<Soon>) -> bool {
    let next = {
        let mut soon = lock(all);
        let next = soon.next();
        soon.is_reading = next.is_some();
        next
    };
    let Some(packed) = next else {
        return false;
    };
    let image = packed.read();
    let mut soon = lock(all);
    // Somebody else may have begun to think meanwhile, or it was worn before it was here.
    if soon.wanted.iter().any(|it| it.which() == packed.which()) {
        soon.here.insert(packed.which(), image);
    }
    true
}
