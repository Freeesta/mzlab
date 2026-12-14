//! wasm-bindgen bridge of `iso-fit` (`mzlab_core::isofit`, `docs/agenti/isotope-fit.md`): the isotope pattern of a formula against a measured spectrum,
//! stick by stick, in every format of the request (document, CSV, `.xlsx`, SVG, batch). A `.wasm` of its own, fetched on the first comparison
//! (`load("isofit")` in `mzlab/web/libreria-worker.js`); the same bytes as `mzlab-cli ion fit` and the app's `isofit` op. Errors are JSON
//! `{"error_key", "params"}` strings.
#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;

/// `iso-fit/1` (or `iso-fit-batch/1`, the CSV table, the SVG figure) as text: `mzlab_core::isofit::fit_text`. A workbook is bytes: `iso_fit_bytes`.
#[wasm_bindgen]
pub fn iso_fit(request_json: &str) -> Result<String, JsValue> {
    mzlab_core::isofit::fit_text(request_json).map_err(|e| JsValue::from_str(&e.to_json()))
}

/// Every format as bytes (`mzlab_core::isofit_json::fit_bytes`): the `.xlsx` workbook of `"format":"xlsx"`, the text formats as UTF-8.
#[wasm_bindgen]
pub fn iso_fit_bytes(request_json: &str) -> Result<Vec<u8>, JsValue> {
    mzlab_core::isofit_json::fit_bytes(request_json).map_err(|e| JsValue::from_str(&e.to_json()))
}

/// `spec-deconv/1` (`mzlab_core::specdeconv::deconvolve_text`, the function of `mzlab-cli spectrum get --deconvolve` and the app's `specdeconv` op): one
/// high-resolution spectrum into isotope clusters with charge and neutral mass. Here because it shares the averagine patterns of `iso_fit` and is as rare.
#[wasm_bindgen]
pub fn spec_deconv(request_json: &str) -> Result<String, JsValue> {
    mzlab_core::specdeconv::deconvolve_text(request_json)
        .map_err(|e| JsValue::from_str(&e.to_json()))
}
