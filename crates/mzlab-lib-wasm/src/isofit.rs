//! `iso_fit` of the library `.wasm`: the bridge of `mzlab_core::isofit` (a file of its own: `lib.rs` is at its line limit).
use wasm_bindgen::prelude::*;

/// `iso-fit/1` (`mzlab_core::isofit::fit_text`, the function `mzlab-cli ion fit` and the app's `isofit` op call): the isotope pattern of a formula against the
/// points of one spectrum, stick by stick. Here because this module has room and already compares spectra. The error is the JSON `{"error_key", "params"}` text.
#[wasm_bindgen]
pub fn iso_fit(request_json: &str) -> std::result::Result<String, JsValue> {
    mzlab_core::isofit::fit_text(request_json).map_err(|e| JsValue::from_str(&e.to_json()))
}
