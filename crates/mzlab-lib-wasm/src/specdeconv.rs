//! `spec_deconv` of the library `.wasm`: the bridge of `mzlab_core::specdeconv` (beside `iso_fit`: this module has room and already reads spectra).
use wasm_bindgen::prelude::*;

/// `spec-deconv/1` (`mzlab_core::specdeconv::deconvolve_text`, the function `mzlab-cli spectrum get --deconvolve` and the app's `specdeconv` op call): one
/// high-resolution spectrum into isotope clusters with charge and neutral mass. The error is the JSON `{"error_key", "params"}` text.
#[wasm_bindgen]
pub fn spec_deconv(request_json: &str) -> std::result::Result<String, JsValue> {
    mzlab_core::specdeconv::deconvolve_text(request_json)
        .map_err(|e| JsValue::from_str(&e.to_json()))
}
