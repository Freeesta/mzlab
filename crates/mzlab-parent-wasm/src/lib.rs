//! wasm-bindgen bridge of the parent card of the Flow input `parent`: `parent` gives `parent/1` (formula, masses, adducts per polarity, isotope pattern,
//! logP and pKa as predictions, the link to a reference MS2) of a request `{"spec", "db", "name", "adduct", "rt", "ms2"}` or of a stored card (`{"card", ...}`). The CLI (`mol parent`) and the
//! app (`feat/grafo`, kind `parent`) run the same `mzlab_feat::chem::parent_card::parent_json`. Errors are JSON `{"error_key", "params"}` strings.
use mzlab_core::error::Error;
use wasm_bindgen::prelude::*;

/// Stable version of the bridge: the page checks that the loaded `.wasm` is the one it was built with.
const BRIDGE: &str = "parentcard/1";

fn js_err(e: Error) -> JsValue {
    JsValue::from_str(&e.to_json())
}

#[wasm_bindgen]
pub fn version() -> String {
    BRIDGE.to_string()
}

/// `parent/1` of a request, the same bytes as `mzlab-cli mol parent --json`.
#[wasm_bindgen]
pub fn parent(request: &str) -> std::result::Result<String, JsValue> {
    mzlab_feat::chem::parent_card::parent_json(request).map_err(js_err)
}
