//! The source of a sample made ready while its index is built (APP-OPEN-ENTRY): as soon as the build has the fingerprints of the members, a thread
//! opens a reader of the dataset and builds the `guscio` of the sample, and `Nativi` takes both at the first route of the slot (`lr_entry`) instead
//! of opening and walking the file again then. Same bytes: the same `open` and `readers_mzml::guscio`, with the SHA-1 the build has just taken.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use mzlab_core::readers_mzml;

use crate::mapped::Held;

/// What a warm thread made: the members and centroiding of the dataset, the sample, its reader and its `guscio`.
struct Warm {
    members: Vec<(String, PathBuf)>,
    centroid: bool,
    c: usize,
    l: Held,
    g: Arc<Vec<u8>>,
}

/// One dataset at a time: the newest build replaces what an older one left unused.
static WARM: Mutex<Option<Warm>> = Mutex::new(None);

fn slot() -> std::sync::MutexGuard<'static, Option<Warm>> {
    WARM.lock().unwrap_or_else(|e| e.into_inner())
}

/// Opens the source of sample `c` on a thread of its own; an error leaves nothing (the route opens it as before).
pub(crate) fn start(members: Vec<(String, PathBuf)>, centroid: bool, c: usize) {
    *slot() = None;
    std::thread::spawn(move || {
        let Ok(mut l) = super::open(&members, centroid) else {
            return;
        };
        let Ok(g) = readers_mzml::guscio(&mut *l, c) else {
            return;
        };
        *slot() = Some(Warm {
            members,
            centroid,
            c,
            l: Held(l),
            g: Arc::new(g),
        });
    });
}

/// The reader and the `guscio` made for this dataset, if a warm thread has finished them; taken once.
pub(crate) fn take(
    members: &[(String, PathBuf)],
    centroid: bool,
) -> Option<(Held, usize, Arc<Vec<u8>>)> {
    let mut g = slot();
    if !g
        .as_ref()
        .is_some_and(|w| w.members == members && w.centroid == centroid)
    {
        return None;
    }
    g.take().map(|w| (w.l, w.c, w.g))
}

/// Test aid (`idxbuild_nat_tests.rs`): whether a warm source is waiting to be taken.
#[cfg(test)]
pub(crate) fn ready() -> bool {
    slot().is_some()
}
