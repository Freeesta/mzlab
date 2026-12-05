//! `parent_ms2`: the reference MS2 of the Flow parent card read from the file the page holds (`parentms2/1`, `mzlab_core::parentms2::check`, the
//! function of `mzlab-cli mol parent-ms2` and of the app). The bytes come through `read(offset, length)` in blocks, so a file over 256 MB is hashed
//! and read without a copy of it in memory.

use js_sys::Function;
use wasm_bindgen::prelude::*;

use crate::blocks::js_blocks;
use crate::error_json;

/// `parentms2/1` of the mzML of `size` bytes, named `file` on the card, for scan `scan`; `card_sha` the card's SHA-256 (or undefined).
/// Errors are JSON with a key (`err.parent.scan` for a scan the file does not hold).
#[wasm_bindgen]
pub fn parent_ms2(
    size: f64,
    read: Function,
    file: &str,
    scan: f64,
    card_sha: Option<String>,
) -> Result<String, JsValue> {
    mzlab_core::parentms2::check(
        js_blocks(read, size as u64),
        file,
        scan as i64,
        card_sha.as_deref(),
    )
    .map_err(|e| error_json(&e))
}
