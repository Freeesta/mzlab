//! The file a live Flow run is staged with for a page file: the ready mzML of a maker's file, else the file itself. After a restart the queue is empty although the app
//! still holds the samples of a `.wiff`; staging the bare `.wiff` would leave its `.wiff.scan` and its sample behind, so such a sample is queued again (the cache
//! folder gives back its mzML when the bytes are the same) and the live run takes the mzML the queue makes.

use serde_json::json;
use std::path::PathBuf;

use crate::engine::State;

impl State {
    /// Queues the maker's file `name` when its mzML is not ready; true when the app holds it as a sample of a maker's file.
    pub(crate) fn conv_ensure(&self, name: &str) -> bool {
        let nat = self
            .store
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(name)
            .is_some_and(|e| e.nat.is_some());
        if nat && self.conv_ready(name).is_none() {
            let _ = self.conv_add(&json!({ "name": name }));
        }
        nat
    }

    /// What the live run stages for `name`: its ready mzML; a maker's file the queue has not made yet is queued and staged as itself (the queue then claims its
    /// `convert.mzml` job and the run takes the mzML it makes); any other file is the registered file.
    pub(crate) fn held_input(&self, name: &str) -> Option<PathBuf> {
        if let Some(p) = self.conv_ready(name) {
            return Some(p);
        }
        self.conv_ensure(name);
        self.store
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(name)
            .map(|e| e.path)
    }
}
