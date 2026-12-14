//! wasm-bindgen bridge of `spectrum get --deconvolve`: `spec-deconv/1` (`mzlab_core::specdeconv::deconvolve_text`), the bytes of the CLI and the app's
//! `specdeconv` op. A `.wasm` of its own: a rare tool, and beside `iso_fit` it took the `isofit` module over its tolerated size; fetched on the first
//! deconvolution (`load("specdeconv")` in `mzlab/web/libreria-worker.js`). Errors are JSON `{"error_key", "params"}` strings.
#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;

/// One high-resolution spectrum into isotope clusters with charge and neutral mass (`spec-deconv/1`, or its CSV table).
#[wasm_bindgen]
pub fn spec_deconv(request_json: &str) -> Result<String, JsValue> {
    mzlab_core::specdeconv::deconvolve_text(request_json)
        .map_err(|e| JsValue::from_str(&e.to_json()))
}
