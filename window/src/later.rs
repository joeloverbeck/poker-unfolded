//! Something that is worked out beside the drawing, on a thread of its own, because it takes longer than a
//! picture may.

use std::sync::{Mutex, OnceLock};
use std::thread::{self, JoinHandle};

pub struct Later<T> {
    coming: Mutex<Option<JoinHandle<T>>>,
    here: OnceLock<T>,
}

impl<T: Send + 'static> Later<T> {
    pub fn begin(work_out: impl FnOnce() -> T + Send + 'static) -> Self {
        Later {
            coming: Mutex::new(Some(thread::spawn(work_out))),
            here: OnceLock::new(),
        }
    }

    /// What is known already.
    pub fn known(it: T) -> Self {
        Later {
            coming: Mutex::new(None),
            here: OnceLock::from(it),
        }
    }

    /// It, once it is worked out.
    pub fn if_here(&self) -> Option<&T> {
        let is_finished = || {
            let coming = self.coming.lock().expect("nobody else failed");
            coming.as_ref().is_some_and(JoinHandle::is_finished)
        };
        if self.here.get().is_none() && is_finished() {
            self.get();
        }
        self.here.get()
    }

    /// Waits until it is worked out.
    pub fn get(&self) -> &T {
        self.here.get_or_init(|| {
            let coming = self.coming.lock().expect("nobody else failed").take();
            let coming = coming.expect("it is not here yet, so it is still coming");
            coming.join().expect("it is worked out without fail")
        })
    }
}
