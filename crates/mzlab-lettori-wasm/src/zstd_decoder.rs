//! The module `zstd` of the page: the zstd decoder (ruzstd) alone, for the plain-zstd arrays of an mzML (MS:1003780). The module `aperti` calls it through `globalThis.mzlabZstd`
//! (zstd_call.rs), so a page that opens no zstd mzML never downloads it and one that does downloads these few KB, not a second copy of the reader.
use wasm_bindgen::prelude::*;

/// `packed` unpacked. It throws "limit" above `cap` bytes, else the text of the decoder's error.
#[wasm_bindgen]
pub fn zstd_decode(packed: &[u8], cap: f64) -> Result<Vec<u8>, JsValue> {
    mzlab_lettori::zstd_hook::unpack(packed, cap as u64).map_err(|e| {
        if e.key == "error.fixedLimit" {
            JsValue::from_str("limit")
        } else {
            JsValue::from_str(&e.to_json())
        }
    })
}
