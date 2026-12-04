//! The route `flow/live/tables` of `rpc` (`flow_live`): the `tables/1` document of the run folder of the app (`mzlab_cli::flow_report::tables`, what `mzlab-cli flow tables` prints),
//! for the list of feature tables on the right of the Flow. No run yet is an empty list, not an error. `flow/live/table_entry` gives the entry of a `.mzfeat`
//! chosen from disk, from the start of the file the page sends (`mzlab_feat::tables::entry_head`).

use mzlab_core::{Error, Result};
use serde_json::Value;

use crate::engine::State;
use crate::rpc::{io_error, text, Answer};

impl State {
    /// `{final?}` (the instance the page marks as final, else the `plan.json` of the folder) -> `tables/1` (`tables` and `skipped`) of the outputs of the last run.
    pub(crate) fn flow_tables(&self, p: &Value) -> Result<Answer> {
        let dir = self.flow_root().join("out");
        if !dir.is_dir() {
            return text(mzlab_feat::tables::document(&[], &[]));
        }
        let (doc, _) = mzlab_cli::flow_report::tables::document_of(&dir, p["final"].as_str())
            .map_err(|e| io_error(&e))?;
        text(doc)
    }

    /// `{name, size, head}` (`head` = base64 of the first bytes of the file) -> the `tables/1` entry of that file; an unreadable table is its error key.
    pub(crate) fn flow_table_entry(&self, p: &Value) -> Result<Answer> {
        let name = p["name"].as_str().unwrap_or_default();
        let size = p["size"].as_f64().unwrap_or(0.0) as u64;
        let head = crate::flow_stage::from_base64(p["head"].as_str().unwrap_or_default())
            .filter(|h| h.len() <= mzlab_feat::tables::HEAD)
            .ok_or_else(|| Error::new("error.badTable"))?;
        text(mzlab_feat::tables::entry_head(name, &head, size, None)?)
    }
}

#[cfg(test)]
#[path = "flow_tables_tests.rs"]
mod tests;
