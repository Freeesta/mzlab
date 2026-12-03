//! The mzML of a whole-file Flow step, read from the page by blocks (`read(k, offset, length) -> Uint8Array`, a view the .wasm copies at once) instead of
//! handed over as bytes: the estimate of the step runs on the tags of the file before anything is decoded, and the file is never in the memory of the
//! .wasm. Used by `flow_ms2`, `flow_ms1_rows`, `flow_transitions` and `flow_uv_peaks`; the functions they call take the same `Data` as `flow run`.

use js_sys::Function;
use mzlab_core::blocks::BlockCache;
use mzlab_core::idxread::ReadAt;
use mzlab_core::Result;

use crate::JsReader;

/// A cache of two blocks of 1 MiB over file `k` of the reader (the passes over an mzML read in blocks of that size; an index or a chromatogram is read at random).
pub(crate) fn blocks(read: &Function, k: u32, size: u64) -> Box<dyn ReadAt> {
    let mut r = JsReader {
        read: read.clone(),
        k,
    };
    let fetch = move |off: u64, buf: &mut [u8]| -> Result<()> { r.read_at(off, buf) };
    Box::new(BlockCache::new(fetch, size, 1 << 20, 2))
}
