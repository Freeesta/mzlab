//! The op `sequence` of `rpc`: the rows of a Thermo sequence file (`.sld`) the app picked. The same `mzlab_core::sequence` calls as `mzlab-cli file sequence`,
//! so the `sequence/1` text is that of the CLI byte for byte (parity test: `tests/parity_sequence.rs`).

use mzlab_core::Result;
use serde_json::Value;

use crate::engine::State;
use crate::rpc::{map_file, text, Answer};

impl State {
    /// `sequence {fid}`: `fid` is the number of a file picked or dropped in the app; the answer is the `sequence/1` document of that file, or the engine's error.
    pub(crate) fn op_sequence(&self, p: &Value) -> Result<Answer> {
        let file = self.picked(p["fid"].as_u64().unwrap_or(0) as u32)?;
        let (m, _) = map_file(&file.path)?;
        let seq = mzlab_core::sequence::read(m.0.bytes(), &file.name)?;
        text(mzlab_core::sequence::to_json(&seq))
    }
}
